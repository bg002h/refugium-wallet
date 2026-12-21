# PLAN: Studio factory phase 0 (slim)

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-20. Plan for `design/SPEC_studio_factory_p0.md` (spec head 3652cbe9,
green after three review rounds; it lands on main separately). Where plan and spec disagree the spec wins and the plan is the
defect. The spec holds every decision, text and refusal; this plan holds the order, the RED rows, the coverage map, the
tests that change and the gate. Any point the spec leaves open is a STOP (listed in "Open STOPs"); the builder never chooses.

**Pins.** Wallet at bc15dcf5 (cites `rw:<path>:<line>@bc15dcf5`); Studio at 3cae2d6f (`rw:studio/<path>:<line>@3cae2d6f`).
Rust 1.92.0 (`rust-toolchain.toml`), nextest, always `--locked`, never `--release`, `$HOME/.cargo/bin` first in PATH.

**Variables.** `STUDIO_BASE` = the latest GREEN Studio head when step S0 starts (today `studio/screens-p3` 3cae2d6f;
`studio/art-assets` is in flight); `STUDIO_BRANCH` = `studio/factory-p0`, local and never pushed; `WALLET_MAIN` = refugium-wallet
`main` when each wallet PR is cut; `P0_BASE` = bc15dcf5 (the base every SP-1 invariant compares with).

## Two code lines and the order

1. **Wallet main** (steps W1 to W6): normal PRs, one per step, class B review (refugium-view is funds code), each merged on its
   own head before the next is cut. No file under `studio/` and no Studio code is ever in a wallet PR (gate stage `phases`).
2. **Studio line** (steps S0 to S11): only on `STUDIO_BRANCH`, local, never pushed or merged to main. It is cut from
   `STUDIO_BASE` after W5 merged, and takes wallet main in by `git merge` (S0, S11): that is why the Studio steps can build against
   a wallet main that already holds the split, the manifest and the zone script.

Order: W1 skin move and the SP-1 invariants; W2 words; W3 bridge (needs W2: `route.rs` reads `refugium_words::variants`); W4 the
Your-screens host; W5 manifest, zone script, CI lines; S0 to S10 (Studio); W6 words out of Core (B-18, last PR of the wallet
line); S11 re-merge and re-run. W6 has no Studio gate: it merges on the wallet rows alone; S11 then runs the Studio suite on
the merged result and, if its row `core_words_are_moved_or_listed` finds an unlisted word, a W6b PR (same rules) fixes it.

## Steps

`needs` lists earlier steps; the gate stage `phases` checks that every need is earlier, that no W step needs an S step and that
no W step's `paths` begin with `studio/`.

| step | line | needs | paths | closes | rows |
|---|---|---|---|---|---|
| W1 | W | none | `crates/mr-gui/ui`, `crates/mr-gui-ui`, `crates/mr-gui/tests`, `scripts/p0-invariants.sh`, `crates/refugium-view/tests`, `flake.nix`, `ci/run-decision.sh`, `scripts/dev-live-preview.sh` | B-3, B-12, B-17 (wallet path edits) | p0_goldens_untouched, p0_literals_unchanged, literal_lexer_handles_rust_edge_cases, p0_skin_ui_lives_in_mr_gui_ui, skin_move_is_pure_rename, old_skin_path_is_unnamed |
| W2 | W | W1 | `crates/refugium-words`, `crates/refugium-view/src`, `crates/refugium-view/tests`, `crates/mr-gui/tests`, `crates/refugium-node/tests`, `scripts/p0-invariants.sh`, `Cargo.toml`, `Cargo.lock` | B-1, B-17 (words tests), I-4 (words half) | words_files_follow_the_move_rule, words_reexport_is_first_item, variants_button_label_is_reexported, words_names_survive, words_moved_are_words, words_crate_has_unwrap_deny |
| W3 | W | W2 | `crates/refugium-bridge`, `crates/refugium-view/src`, `crates/refugium-node/tests`, `crates/refugium-view/tests`, `Cargo.toml`, `Cargo.lock` | B-2, B-17 (bridge tests), I-4 (bridge half) | p0_route_lives_in_bridge, route_move_changes_one_line, bridge_crate_has_unwrap_deny |
| W4 | W | W3 | `crates/mr-gui-ui/ui/yours`, `crates/mr-gui-ui/ui/shell.slint`, `crates/mr-gui-ui/ui/app.slint`, `crates/mr-gui/tests` | B-4, I-1 | p0_host_is_empty_and_hidden, yours_screens_slots_shift, yours_leave_clears_and_navigates, yours_host_source_shape, shell_and_app_wire_the_host |
| W5 | W | W4 | `studio-base.toml`, `scripts/studio-zone-check.sh`, `scripts/studio-zone-check-test.sh`, `scripts/README.md`, `.github/workflows/ci.yml` | B-5, B-6, I-5 (script half), I-6 (script half) | p0_words_crate_has_no_dependency, zone_self_test_catches_every_plant, manifest_funds_lists_equal_the_spec, zx_usage_exits_2, zx_cannot_run_exits_3, zx_made_json_unreadable, zx_last_line_formats, zx_rename_counts_both_paths, zx_studio_records_are_ignored, zx_manifest_core_dir_gives_non_core, zx_manifest_member_not_key, zx_manifest_key_not_member, zx_manifest_deps_differ, zx_manifest_funds_file_missing, zx_manifest_lists_overlap, zx_manifest_glob_matches_nothing, zx_manifest_engine_refusals, zx_manifest_read_at_base, zx_zone_stage_prints_the_table, zx_c1_route_enum, zx_c2_struct_named_in_a_bridge, zx_c3_tokens_and_navigate, zx_c4_first_argument_exceptions, zx_c5_exceptions, zx_comments_removed_strings_kept, zx_after_vectors, zx_deleted_file_after, zx_record_trimmed_reason, ci_policy_runs_the_zone_check |
| S0 | S | W5 | `studio/` (branch and merge only) | none | none (baseline: the failing list of the merged tree is recorded) |
| S1 | S | S0 | `studio/engine/src`, `studio/engine/tests/real_source.rs` | B-7 (manifest reading), B-8 (S1 couplings), B-17 (Studio paths), I-3 | words_in_bridge_are_found, manifest_unknown_key_refuses_project, manifest_contract_must_be_1, manifest_bad_values_refuse_project, non_git_project_reads_manifest_from_disk, couplings_follow_a_changed_manifest |
| S2 | S | S1 | `studio/engine/src/zones.rs`, `studio/engine/src/projects.rs`, `studio/engine/tests/real_source.rs` | B-7 (lookup, constructs, kinds, base ref), I-2, I-8, I-9 | zone_of_every_path_matches_the_table, manifest_from_base_not_tree, base_ref_is_set_when_a_project_is_made, base_ref_moves_to_the_source_head, a_version_named_base_does_not_move_the_base, pre_p0_project_uses_original_as_base |
| S3 | S | S2 | `studio/engine/src` (`overrides.rs`, `ops.rs`, `main.rs`, `journal.rs`), `studio/engine/tests/real_source.rs` | B-9 (flow, record, Core refusal, exit codes) | warned_edit_without_reason_is_not_made, warned_edit_with_reason_is_recorded, override_with_blank_reason_is_refused, override_reason_rules, override_without_finding_is_ignored, several_findings_one_reason, overrides_json_and_override_lines, warning_reworded_is_warned, warning_words_on_your_screen_stays_a_flag, warning_hidden_on_your_screen_stays_a_flag, funds_words_of_a_shared_part_are_warned, undo_takes_the_override_record_away, core_edit_writes_a_core_work_order, core_order_numbering_and_text, free_and_core_places_make_nothing, help_names_override |
| S4 | S | S3 | `studio/engine/src` (`zones.rs`, `overrides.rs`, `main.rs`), `studio/engine/tests/real_source.rs` | B-7 (made.json, hand), B-9 (confirm, revert-path, overrides, zone verbs), I-5, I-6 | zone_engine_and_script_agree, studio_edit_does_not_take_in_a_hand_edit, made_json_follows_edits_and_undo, confirm_records_one_override_per_finding, confirm_refusals, revert_path_puts_the_file_back, revert_path_refusals, record_approves_only_its_content, zone_verb_lines, overrides_verb_output, help_names_the_new_verbs |
| S5 | S | S4 | `studio/engine/src/export.rs`, `studio/engine/src/screens.rs`, `studio/engine/tests/real_source.rs` | B-10, B-17 (funds tests) | funds_screens_come_from_the_manifest, unclassified_screen_refuses_the_project, funds_function_and_word_list_are_gone |
| S6 | S | S5 | `studio/engine/src` (`yours.rs`, `ops.rs`, `screens.rs`), `studio/engine/tests/real_source.rs` | B-11, B-8 (closes here), B-9 (closes with the HELP row), B-17 (closes here) | your_screen_registers_skin_side, promote_screen_is_warned_and_registers_route, promote_follows_the_manifest_paths, registry_screens_are_listed_shown_and_reached, help_names_promote_screen, engine_names_no_wallet_crate |
| S7 | S | S6 | `studio/engine/src` (`build.rs`, `export.rs`, `main.rs`), `studio/engine/tests/real_source.rs` | B-14, I-7 | build_refuses_on_zone_check_failure, build_advice_can_be_followed, hand_reworded_warning_refuses_build, overrides_show_in_report_and_exports, zone_check_could_not_run, exports_carry_the_zone_line |
| S8 | S | S7 | `studio/engine/src`, `studio/engine/tests/real_source.rs` | B-15 | zone_move_needs_confirm, old_project_is_look_only, merge_in_of_an_old_project_makes_it_normal, hand_change_review_line_and_refusal, agent_run_headless_follows_the_cli_rules |
| S9 | S | S8 | `studio/window/src`, `studio/window/ui`, `studio/engine/src/overrides.rs`, `studio/engine/tests/real_source.rs`, `scripts/studio-p0-walk.sh` | B-13 | warned_dialog_text_is_the_spec_text, review_groups_list_overrides_and_core_orders, review_lines_for_zone_moves, window_walk_on_a_hidden_display |
| S10 | S | S9 | `studio/README.md` | B-16 | readme_names_every_new_verb_and_exit_code |
| W6 | W | W5 | `crates/refugium-view/src`, `crates/refugium-words/src` | B-18 | p0_literals_unchanged, p0_goldens_untouched, words_names_survive, words_files_follow_the_move_rule, words_moved_are_words, words_moved_format_strings_take_str_or_display |
| S11 | S | S10, W6 | `studio/engine/tests/real_source.rs`, `studio/engine/tests/p0_kept_words.tsv` | P0 done | core_words_are_moved_or_listed |

## Build impact closure (B-n each closes its FOLLOWUPS `owed-to-build` line in the GREEN commit named)

| item | what | step (closing GREEN) |
|---|---|---|
| B-1 | refugium-words by the move rule; re-exports in 10 `texts.rs` and `variants.rs` | W2 |
| B-2 | refugium-bridge; `route.rs` moved; re-export | W3 |
| B-3 | `mr-gui/ui` to `mr-gui-ui/ui`; comments; flake; SP-11.1 path edits | W1 |
| B-4 | `yours/host.slint`, two `shell.slint` lines, one `app.slint` line | W4 |
| B-5 | `studio-base.toml` v0 | W5 |
| B-6 | zone script, self-test, catalogue row, `policy` lines | W5 |
| B-7 | engine `zones.rs`, manifest read from base, lookup, C1-C5, kinds, base ref, `made.json`, `hand` | S1 (reading), S2 (lookup, constructs, kinds, base ref), S4 (`made.json`, `hand`); closes at S4 |
| B-8 | every SP-7.2 coupling point reads the manifest | S1 (the couplings that exist at S1), S5 (`funds.screens`), S6 (`ui.route_enum`, `ui.router`, `ui.yours_host`, the last three rows of SP-7.2: the `bridge.slint` imports and lookups, the `shell.slint` row, the texts naming `route.rs`/`shell.rs`); closes at S6 |
| B-9 | Warned flow, `--override`, `overrides.json`, Undo, Core refusal and orders, exits 2 and 3, verbs, `after`, HELP | S3, S4, S6; closes at S6 (HELP row `help_names_promote_screen` is the last) |
| B-10 | `funds()` deleted; manifest list; `funds` field; refusal | S5 |
| B-11 | skin-side registry; `YourRoutes`; `promote-screen` | S6 |
| B-12 | the two P0 scripts of SP-1 item 3 | W1 |
| B-13 | window: dialog, Review groups, promote button | S9 |
| B-14 | report, work order, to-do sections; zone line in exports | S7 |
| B-15 | E-1, E-4, E-8 | S8 |
| B-16 | Studio README | S10 |
| B-17 | SP-11 test changes both sides | W1, W2, W3 (wallet); S1, S5, S6 (Studio); closes at S6 |
| B-18 | words out of Core files | W6 (merge), S11 (proof) |

## Round-3 Importants (owned by the build)

| item | step | rows that close it |
|---|---|---|
| I-1 `YourScreens` exported from `app.slint` | W4 | shell_and_app_wire_the_host, p0_host_is_empty_and_hidden (reaches the global from Rust) |
| I-2 base ref `refs/studio-base/<slug>` | S2 | base_ref_is_set_when_a_project_is_made, a_version_named_base_does_not_move_the_base |
| I-3 `words.dirs` holds `refugium-bridge/src` | S1 | words_in_bridge_are_found, manifest_funds_lists_equal_the_spec (W5 manifest value) |
| I-4 timer guard scans the new crates | W2, W3 | the existing test `no_timer_in_node_or_models` (rule below: RED commit widens it and plants a timer in each new crate in a scratch copy) |
| I-5 `bridge` after hashes both constructs as a pair | W5, S4 | zx_after_vectors, zone_engine_and_script_agree (ST-6 tree) |
| I-6 C5 exempts `@image-url`; ST-21 | W5, S4 | ST-21 in zone_self_test_catches_every_plant, plan leg of zone_engine_and_script_agree, zx_c5_exceptions |
| I-7 engine maps by problem lines; script exit 2/3 is "could not run" | S7 | zone_check_could_not_run, build_refuses_on_zone_check_failure |
| I-8 no base ref: Original is the base, E-4 applies | S2, S8 | pre_p0_project_uses_original_as_base, old_project_is_look_only |
| I-9 base moves to the merged source head, never the project head | S2 | base_ref_moves_to_the_source_head |

## Rows

TRACE rows (the 29 of SP-12): the Rule cell of the spec's table and its plan legs below are binding. A plan row covers a spec
sentence that no TRACE row quotes. Columns: `line` W = wallet workspace, S = Studio workspace (`cd studio`), X = a command
(`filter` cell holds it); `filter` is a nextest filterset for W and S rows; `before` and `after` are the match counts (X rows:
the exit code) before the step's RED commit and after its GREEN.

| row | line | filter | before | after | RED reason (at the RED commit) | mutant it catches |
|---|---|---|---|---|---|---|
| p0_goldens_untouched | X | `scripts/p0-invariants.sh goldens` | 0 | 0 | planted: one byte of one golden changed in a scratch worktree: exit 1, line `FAIL goldens: <path>` (passes on the base) | compares file names only, or compares with HEAD~1 |
| p0_literals_unchanged | X | `scripts/p0-invariants.sh literals` | 0 | 0 | planted: one literal edited in a scratch copy: exit 1, line `FAIL literals: <n> differ, first: <value>` (passes on the base) | compares counts only, or only `const` literals |
| literal_lexer_handles_rust_edge_cases | X | `scripts/p0-invariants.sh --self-test` | 1 | 0 | fixtures exist, lexer stubbed: exit 1, `FAIL lexer: <case>` | a lexer that reads `'a` as a char literal, skips raw strings, or reads strings inside comments |
| p0_skin_ui_lives_in_mr_gui_ui | W | `package(refugium-view) & binary(p0_split) & test(=p0_skin_ui_lives_in_mr_gui_ui)` | 0 | 1 | assertion: `crates/mr-gui-ui/ui/app.slint` missing | checks only that the new path exists |
| skin_move_is_pure_rename | X | `scripts/p0-invariants.sh rename` | 1 | 0 | `FAIL rename: 0 of 55 files renamed` | a copy that leaves the old files, or edits a byte |
| old_skin_path_is_unnamed | X | `test -z "$(git grep -l 'crates/mr-gui/ui' -- . ':!design' ':!BugHunt-2026-11-25-fable.md' ':!crates/refugium-view/tests/w2_sitting.rs' ':!scripts/spec-gate-studio-p0.sh' ':!scripts/plan-gate-studio-p0.sh' ':!scripts/p0-invariants.sh')"` | 1 | 0 | exit 1 at the RED commit (it lists `ci/run-decision.sh`, `crates/mr-gui-ui/build.rs`, `crates/mr-gui-ui/src/lib.rs`, `flake.nix`, `scripts/dev-live-preview.sh`); exit 0 after GREEN (the excluded files keep the old path on purpose: history, the refusal of the deleted file, the two gates and the invariant script that compare with P0_BASE) | a move that forgets `flake.nix` or a comment |
| words_files_follow_the_move_rule | W | `package(refugium-words) & binary(move_rule) & test(=words_files_follow_the_move_rule)` | 0 | 1 | skeleton files hold no item while the base `texts.rs` files hold movable ones: `shell.rs holds 0 items`, then per file the first offending line | moves a `fn` naming `crate::`/`sbtc`/`fee_string`, leaves a non-`pub` item, or moves a `#[cfg(test)]` module |
| words_reexport_is_first_item | W | `package(refugium-view) & binary(p0_words) & test(=words_reexport_is_first_item)` | 0 | 1 | `balance/texts.rs: first item is not pub use refugium_words::balance::*;` (ten files) | the `pub use` placed last, or missing in one of the ten files |
| variants_button_label_is_reexported | W | `package(refugium-view) & binary(p0_words) & test(=variants_button_label_is_reexported)` | 0 | 1 | `variants.rs:19 is not pub use refugium_words::variants::BUTTON_LABEL;` | a second copy of the constant left in `variants.rs` |
| words_names_survive | X | `scripts/p0-invariants.sh names` | 0 | 0 | planted in a scratch worktree after GREEN: one moved const copied back into its old `texts.rs`, then one deleted: exit 1, `FAIL names: <n> lost, <m> duplicated` (passes at the RED commit: nothing has moved) (names of public `const`, `static`, `fn` of the ten files and `BUTTON_LABEL` at the base found in exactly one of old file or words file) | copies an item instead of moving it, or drops one |
| words_moved_are_words | X | `scripts/p0-invariants.sh --self-test && scripts/p0-invariants.sh words` | 0 | 0 | planted in a scratch worktree after GREEN, each alone: (a) `pub const P: &str = "m/86h/1h/0h";` added to `crates/refugium-words/src/shell.rs`: exit 1, `FAIL words: crates/refugium-words/src/shell.rs:<n> path "m/86h/1h/0h"`; (b) `pub fn g() -> &'static str { "m/86h/1h/0h" }` added to the same file: the same exit and line; (c) the `script` regex deleted from the words stage in a scratch copy of `scripts/p0-invariants.sh`: `--self-test` exit 1, `FAIL words-self-test: wsh(sortedmulti({},{}))` (passes at the RED commit: the crate holds no item yet; these plants run from W1, when `scripts/p0-invariants.sh` exists) | a words stage that skips `fn` bodies, or a marker missing (each marker has a self-test case) |
| words_crate_has_unwrap_deny | X | `bash scripts/check-unwrap-deny.sh` | 1 | 0 | skeleton crate without the lints table: exit 1, names `crates/refugium-words` | the lints table missing `expect_used` |
| p0_route_lives_in_bridge | W | `package(refugium-view) & binary(p0_split) & test(=p0_route_lives_in_bridge)` | 0 | 1 | compile error: unresolved crate `refugium_bridge`; then (skeleton) `ALL.len() == 27` and `TypeId` of the two `Route` paths equal | a copy of `Route` in the bridge (two types), or `ALL` of another length |
| route_move_changes_one_line | X | `test "$(git diff -M --numstat P0_BASE HEAD -- crates/refugium-view/src/route.rs crates/refugium-bridge/src/route.rs)" = "$(printf '1\t1\tcrates/{refugium-view => refugium-bridge}/src/route.rs')"` (P0_BASE written as bc15dcf5) | 1 | 0 | exit 1 while the diff prints nothing (no move yet); after GREEN the diff is the one line `1<TAB>1<TAB>crates/{refugium-view => refugium-bridge}/src/route.rs`, exit 0 | a rewrite of the file while moving it |
| bridge_crate_has_unwrap_deny | X | `bash scripts/check-unwrap-deny.sh` | 1 | 0 | skeleton without lints: exit 1, names `crates/refugium-bridge` | the lints table missing |
| p0_host_is_empty_and_hidden | W | `binary(gui_tests) & test(=yours_host::p0_host_is_empty_and_hidden)` | 0 | 1 | `YourScreens` is not an exported global (Rust compile error until `app.slint` exports it); then `current` is `""` and no `YourScreensHost` element is in the tree | an `if true:` host, or `current` defaulting to a non-empty id |
| yours_screens_slots_shift | W | `binary(gui_tests) & test(=yours_host::yours_screens_slots_shift)` | 0 | 1 | stub functions: `open("a")`,`open("b")` give current `b`, back-1 `a`; `back()` gives current `a`, back-1 `""`; ten opens a1..a10 leave current a10, back-1 a9 and back-8 a2, and a1 is gone; `back()` on an empty back-1 gives `current == ""` | `back()` that does not clear back-8, or `open` that keeps more than eight |
| yours_leave_clears_and_navigates | W | `binary(gui_tests) & test(=yours_host::yours_leave_clears_and_navigates)` | 0 | 1 | after opens, `leave(Route.start)` gives current `""`, all eight slots `""` and the shell's current route is `Route.start` | `leave` that clears only `current`, or never calls `ShellBridge.navigate` |
| yours_host_source_shape | W | `binary(gui_tests) & test(=yours_host::yours_host_source_shape)` | 0 | 1 | `host.slint` lacks the two marker comment lines, `background: Theme.ground;`, the `FocusScope` Esc handler calling `YourScreens.back()`, and has a branch between the markers | markers present but a branch left between them |
| shell_and_app_wire_the_host | W | `binary(gui_tests) & test(=yours_host::shell_and_app_wire_the_host)` | 0 | 1 | `shell.slint`: the import is not the last import, the `if YourScreens.current != "": YourScreensHost { }` line is not the last child of `AppWindow` (after the Receive picker); `app.slint`: no `export { YourScreens } from "yours/host.slint";` right after the `HelpBridge` export; `YourScreensHost` is not exported | the host as first child (moves every element address), or exporting `YourScreensHost` |
| p0_words_crate_has_no_dependency | X | `scripts/studio-zone-check.sh manifest` | 1 | 0 | run in a scratch worktree at P0_BASE with `studio-base.toml` copied in and committed there: `MANIFEST ...` lines for `refugium-words` and `refugium-bridge`, last line `manifest: FAIL (<k> problems)` (the stated RED: crate missing); at the head `manifest: PASS` | a manifest stage that accepts a `[crates]` key that is not a workspace member (the deps mutant is zx_manifest_deps_differ's) |
| zone_self_test_catches_every_plant | X | `scripts/studio-zone-check.sh --self-test` | 1 | 0 | RED commit: all 21 planted cases written, `check` unimplemented: prints `FAIL ST-1` .. `FAIL ST-21`, exit 1; GREEN prints `ok ST-1` .. `ok ST-21`, exit 0 | the mutant ledger below, each shown failing its named case |
| manifest_funds_lists_equal_the_spec | X | `P0_BUILT=1 scripts/plan-gate-studio-p0.sh lists design/PLAN_studio_factory_p0.md design/SPEC_studio_factory_p0.md` | 1 | 0 | `FAIL lists: studio-base.toml missing`, exit 1 (no manifest yet) | a manifest list that differs by one id from SP-5 |
| zx_usage_exits_2 | X | `scripts/studio-zone-check-test.sh usage` | 1 | 0 | no stage, `bogus`, `check` without `--base`: each exit 2 | an unknown stage that falls through to exit 0 or 1 |
| zx_cannot_run_exits_3 | X | `scripts/studio-zone-check-test.sh cannot-run` | 1 | 0 | `check --base 0000000 --head HEAD`, `manifest --rev nope`, a base without `studio-base.toml`: each exit 3, with a non-empty last stderr line naming the missing commit or file (SP-8) | a missing commit reported as a problem (exit 1) |
| zx_made_json_unreadable | X | `scripts/studio-zone-check-test.sh made-json` | 1 | 0 | `.studio/made.json` holding `[]`, then `{"a":1}`: exit 3, stdout empty and the last stderr line `made.json is not readable.`; a missing file: no entries, exit 0 | treats an unreadable file as empty |
| zx_last_line_formats | X | `scripts/studio-zone-check-test.sh last-line` | 1 | 0 | a passing tree ends `zone check: PASS (<n> files: <f> free, <w> warned with a reason)` with n, f, w counted by hand for the fixture; a failing one ends `zone check: FAIL (<k> problems)`; `manifest` ends `manifest: PASS` / `manifest: FAIL (<k> problems)`; problem lines are `CORE <path>: changed, and Studio never changes the core`, `WARNED <path> (<kind>): changed without an override`, `REASON <id> (<path>): the override has no reason` | wrong counts, or a `FAIL` count that omits `REASON` lines |
| zx_rename_counts_both_paths | X | `scripts/studio-zone-check-test.sh rename` | 1 | 0 | a Core file renamed to a Free path: a `CORE` line for the old path; a Free file renamed into a Core path: a `CORE` line for the new | reads only the new path of a rename |
| zx_studio_records_are_ignored | X | `scripts/studio-zone-check-test.sh studio-dir` | 1 | 0 | a head that changes only `.studio/**` files: PASS, and `files` count excludes them; no `overrides.json` at head: no records | counts `.studio/**` as a Core change |
| zx_manifest_core_dir_gives_non_core | X | `scripts/studio-zone-check-test.sh manifest core-dir` | 1 | 0 | a `[[zone]]` entry matching a tracked path under `crates/refugium-node` with zone `free`: a `MANIFEST` line, FAIL | checks only entries that match the whole crate directory |
| zx_manifest_member_not_key | X | `scripts/studio-zone-check-test.sh manifest member` | 1 | 0 | a workspace member whose directory is not a key of `[crates]`: a `MANIFEST` line | accepts an unlisted crate |
| zx_manifest_key_not_member | X | `scripts/studio-zone-check-test.sh manifest key` | 1 | 0 | a `[crates]` key that is not a workspace member's directory: a `MANIFEST` line | accepts a stale key |
| zx_manifest_deps_differ | X | `scripts/studio-zone-check-test.sh manifest deps` | 1 | 0 | `refugium-bridge` given a new normal dependency: a `MANIFEST` line; a crate with no `[deps]` entry (`mr-gui`) is not checked: no line | counts dev-dependencies, or checks crates without a `[deps]` entry |
| zx_manifest_funds_file_missing | X | `scripts/studio-zone-check-test.sh manifest funds-file` | 1 | 0 | a `[funds] files` entry that does not exist: a `MANIFEST` line | skips the existence check |
| zx_manifest_lists_overlap | X | `scripts/studio-zone-check-test.sh manifest overlap` | 1 | 0 | one id in both `screens` and `not_screens`: a `MANIFEST` line | checks only duplicates inside one list |
| zx_manifest_glob_matches_nothing | X | `scripts/studio-zone-check-test.sh manifest glob` | 1 | 0 | a `[[zone]]` glob matching no tracked path: a `MANIFEST` line | skips the check, or matches against untracked files |
| zx_manifest_engine_refusals | X | `scripts/studio-zone-check-test.sh manifest engine` | 1 | 0 | a manifest with `[base] colour = "x"`, `contract = 2` and no `ui.dir`: FAIL with the lines `MANIFEST contract is 2, and this Studio reads contract 1 only`, `MANIFEST ui.dir is missing` and `MANIFEST base.colour is not a key of contract 1`, in that order (STOP-1); and, each planted alone, the plants of `manifest_bad_values_refuse_project` give their `MANIFEST` lines (a not-TOML file: that one line only, then `manifest: FAIL (1 problems)`) | a `manifest` stage that checks only the SP-3.1 refusals, so CI passes a manifest every Studio refuses |
| zx_manifest_read_at_base | X | `scripts/studio-zone-check-test.sh read-at-base` | 1 | 0 | head's `studio-base.toml` adds a first `[[zone]]` entry making `crates/refugium-view/src/**` free and head changes a line of `crates/refugium-view/src/send/amounts.rs`: the lines `CORE crates/refugium-view/src/send/amounts.rs: changed, and Studio never changes the core` and `CORE studio-base.toml: changed, and Studio never changes the core` (compared as a set: SP-8 gives no order of problem lines), last line `zone check: FAIL (2 problems)` | the manifest read from `--head` (M6; ST-10 cannot catch it: `studio-base.toml` is Core under either manifest) |
| zx_zone_stage_prints_the_table | X | `scripts/studio-zone-check-test.sh zone-stage` | 1 | 0 | `zone` prints one line per path (`<path>: free`, `<path>: warned (<kind>)`, `<path>: core`, `<path>: not code`) for one path of every row of SP-3.4 (a construct row: a `.slint` file holding that construct, which prints its file's zone) and exits 0; first matching `[[zone]]` entry wins, then the longest `[crates]` prefix, then core | the last matching entry winning, or a shortest prefix |
| zx_c1_route_enum | X | `scripts/studio-zone-check-test.sh c1` | 1 | 0 | a variant added to `enum Route` in `bridge.slint` (Free file): `WARNED ... (route)`; whitespace-only change: PASS; file without the enum: after value hashes `[""]` | compares the raw text without folding whitespace |
| zx_c2_struct_named_in_a_bridge | X | `scripts/studio-zone-check-test.sh c2` | 1 | 0 | a field added to a `struct` whose name appears inside a `global <Name>Bridge` block: `WARNED ... (bridge)`; the same edit to a struct named by no bridge: PASS | flags every struct, or no struct |
| zx_c3_tokens_and_navigate | X | `scripts/studio-zone-check-test.sh c3` | 1 | 0 | an extra `SendBridge.broadcast` token: `(bridge)`; an extra `ShellBridge.navigate` token: PASS; a member with a digit and `-` (`balance-2`) is a token | counts `ShellBridge.navigate`, or members with uppercase |
| zx_c4_first_argument_exceptions | X | `scripts/studio-zone-check-test.sh c4` | 1 | 0 | `Route.x` as the first argument of `navigate(`, `leave(` or `open(` changed: PASS; `Route.x` in a condition changed: `(router)` | exempts every `Route.` token, or none |
| zx_c5_exceptions | X | `scripts/studio-zone-check-test.sh c5` | 1 | 0 | in a file of `[funds] files`: an `import` path, an `@image-url(` argument and a `YourScreens.open(` argument changed: PASS; any other string literal changed: `(funds-words)`; the same literal in a file not in the list: PASS | exempts too little (I-6) or too much |
| zx_comments_removed_strings_kept | X | `scripts/studio-zone-check-test.sh comments` | 1 | 0 | a `// Route.x` or `/* SendBridge.y */` comment added: PASS; a string literal holding `"// not a comment"` changed in a funds file: `(funds-words)` | strips `//` inside a string |
| zx_after_vectors | X | `scripts/studio-zone-check-test.sh vectors` | 1 | 0 | for each of the five vectors below, a fixture tree whose Warned finding has that extraction and a record whose `after` is the listed hash: `check` gives PASS; with the record's `after` replaced by the sha256 of the `ensure_ascii=True` form (vector 4) or of the `", "`/`": "`-separated form (vectors 2 to 5): `WARNED`; RED: `check` unimplemented, exit 1 (the plan gate stage `vectors` separately checks the table's own hashes) | `ensure_ascii` escaping, a spaced separator, or hashing only C2 for `bridge` |
| zx_deleted_file_after | X | `scripts/studio-zone-check-test.sh deleted` | 1 | 0 | a deleted Warned file with a record whose `after` is `deleted`: PASS; with the old file's hash: `WARNED` | hashes empty bytes for a deleted file |
| zx_record_trimmed_reason | X | `scripts/studio-zone-check-test.sh reason` | 1 | 0 | a reason of tabs and spaces: `REASON` and `WARNED`; `" x "`: met | does not trim |
| ci_policy_runs_the_zone_check | X | `test "$(awk '/^  policy:$/{p=1;next} /^  [a-z][a-z0-9-]*:$/{p=0} p' .github/workflows/ci.yml | grep -cE 'studio-zone-check\.sh (manifest|--self-test)')" = 2` | 1 | 0 | exit 1 (no line); GREEN: the two lines (`manifest` and `--self-test`) inside the `policy` job, exit 0 (the same lines under `regtest:` give exit 1; the PR description says it edits `.github/`) | a line in the wrong job |
| words_in_bridge_are_found | S | `package(studio-engine) & binary(real_source) & test(=words_in_bridge_are_found)` | 0 | 1 | a copy of the wallet with the split: `find "Plates"` lists no place in `crates/refugium-bridge/src/route.rs` (the index still reads two fixed directories); GREEN: it lists one, and `text` there without `--override` exits 3 with kind `route` (plan leg: the same `text` with a reason is made and recorded `route`) [TRACE] | a `words.dirs` that lists the bridge but a lookup that skips Warned crates |
| manifest_unknown_key_refuses_project | S | `package(studio-engine) & binary(real_source) & test(=manifest_unknown_key_refuses_project)` | 0 | 1 | a manifest with one unknown key: `Project::open` refuses; the CLI prints one line that starts `studio-base.toml: ` and ends `.`, exit 1, no file written (STOP-1: for a planted `[base] colour = "x"` the whole line is `studio-base.toml: base.colour is not a key of contract 1.`) | an unknown key ignored |
| manifest_contract_must_be_1 | S | `package(studio-engine) & binary(real_source) & test(=manifest_contract_must_be_1)` | 0 | 1 | `contract = 2`: the line `studio-base.toml: contract is 2, and this Studio reads contract 1 only.`; a missing `contract`: `studio-base.toml: contract is missing.`; exit 1 both (STOP-1) | accepting any integer |
| manifest_bad_values_refuse_project | S | `package(studio-engine) & binary(real_source) & test(=manifest_bad_values_refuse_project)` | 0 | 1 | one manifest per plant, `Project::open` refuses and the CLI prints the whole line, exit 1, no file written: not TOML (a line that starts `studio-base.toml: it does not read as TOML (` and ends `).`); `ui.dir = 3`: `studio-base.toml: ui.dir has a value this Studio cannot use.`; entry 12's `zone = "fre"`: `zone[12].zone has ...`; entry 12's `kind = "x"`: `zone[12].kind has ...`; `kind = "route"` added to entry 1: `zone[1].kind has ...`; `kind` removed from entry 12: `studio-base.toml: zone[12].kind is missing.`; `[crates]` `"crates/refugium-view" = "fre"`: `studio-base.toml: crates."crates/refugium-view" has a value this Studio cannot use.`; first row that applies: a missing `ui.dir` plus an unknown `base.colour` gives only `studio-base.toml: ui.dir is missing.`; first key in file order: `ui.dir = 3` plus entry 12's `zone = "fre"` gives only the `ui.dir` line | an engine that treats an unknown zone value as not Core |
| non_git_project_reads_manifest_from_disk | S | `package(studio-engine) & binary(real_source) & test(=non_git_project_reads_manifest_from_disk)` | 0 | 1 | a project that is not a git worktree (the engine own tests): `zone` answers from `studio-base.toml` in its root; editing that file changes the answer | always reading `git show` |
| couplings_follow_a_changed_manifest | S | `package(studio-engine) & binary(real_source) & test(=couplings_follow_a_changed_manifest)` | 0 | 1 | the real source copied with the skin at `skin/ui` and `ui.dir`, `ui.art_dir`, `words.dirs` (bridge dir moved to `w/bridge`), `screens.name_files` and `commands.check` (an argv that appends a marker to a file) changed to match: `screens`, `find`, `art-in` and the check all follow (marker file written once per edit); one leg per SP-7.2 row that exists at S1 (every row but `FUNDS_WORDS`/`funds()`, built at S5, and the `bridge.slint`/shell-branch row and the last three rows of SP-7.2, built at S6; their legs are in `funds_screens_come_from_the_manifest` and `promote_follows_the_manifest_paths`) | a path left hard-coded in one of the SP-7.2 coupling points |
| engine_names_no_wallet_crate | S | `package(studio-engine) & binary(real_source) & test(=engine_names_no_wallet_crate)` | 0 | 1 | `git grep -nE "crates/|mr-gui|refugium-(view|words|bridge|node)|route\.rs|shell\.rs|bridge\.slint|shell\.slint|FUNDS_WORDS|RUST_DIRS|GUARDS" -- studio/engine/src` prints no line outside comments except the two SP-7.3 lines holding `trim_start_matches("crates/")`; at S6's RED commit it still prints the lines of SP-7.2's last rows (46 lines at 3cae2d6f, comments dropped; SP-7.3 leaves: the words "one open Refugium" and "The Refugium shield" match none of the patterns) | a coupling point kept as a default |
| zone_of_every_path_matches_the_table | S | `package(studio-engine) & binary(real_source) & test(=zone_of_every_path_matches_the_table)` | 0 | 1 | one path per row of SP-3.4 gives the printed zone and kind; for the construct rows a plant of that construct in `bridge.slint` or `shell.slint` gives that kind; [TRACE]; `.studio/overrides.json` prints `.studio/overrides.json: not code` (STOP-2) | a prefix lookup that ignores `[[zone]]` order |
| zone_engine_and_script_agree | S | `package(studio-engine) & binary(real_source) & test(=zone_engine_and_script_agree)` | 0 | 1 | for the ST-1 .. ST-20 trees (the test plants them in Rust from the SP-8 table; STOP-free) the engine's findings and `after` values equal the real script's `check` output and records; plan leg: the ST-21 tree (an `@image-url` argument changed in `round/send.slint`) gives no finding in both [TRACE] | an engine C5 that counts art literals, a `bridge` after that hashes only C2 |
| manifest_from_base_not_tree | S | `package(studio-engine) & binary(real_source) & test(=manifest_from_base_not_tree)` | 0 | 1 | editing the working tree's `studio-base.toml` changes no `zone` output; committed into the project branch by plain git, `check --base <base> --head HEAD` reports `CORE studio-base.toml` [TRACE] | reading the manifest from the working tree |
| base_ref_is_set_when_a_project_is_made | S | `package(studio-engine) & binary(real_source) & test(=base_ref_is_set_when_a_project_is_made)` | 0 | 1 | a new project has `refs/studio-base/<slug>` at the source HEAD that was brought in; `refs/studio/<slug>/Original` exists apart | the base stored under `refs/studio/<slug>/` |
| base_ref_moves_to_the_source_head | S | `package(studio-engine) & binary(real_source) & test(=base_ref_moves_to_the_source_head)` | 0 | 1 | after a successful "bring the newest source in", fast-forward case and merge case: the ref is the source head that was brought in, not the project HEAD after the merge; after a failed merge it did not move | moving the ref to the project HEAD (launders every edit) |
| a_version_named_base_does_not_move_the_base | S | `package(studio-engine) & binary(real_source) & test(=a_version_named_base_does_not_move_the_base)` | 0 | 1 | `save base` makes a version `base` and leaves `refs/studio-base/<slug>` as it was; `versions` lists it as a version | a base ref inside `refs/studio/<slug>/` |
| pre_p0_project_uses_original_as_base | S | `package(studio-engine) & binary(real_source) & test(=pre_p0_project_uses_original_as_base)` | 0 | 1 | a project with no base ref: `zone` and `revert-path` read the commit at `refs/studio/<slug>/Original`; no `studio-base.toml` is there, so E-4 applies; no base ref is created by an edit or a version save | creating the ref lazily on open |
| warned_edit_without_reason_is_not_made | S | `package(studio-engine) & binary(real_source) & test(=warned_edit_without_reason_is_not_made)` | 0 | 1 | `text` on a part of `round/send.slint`: stdout exactly the two lines of SP-4.2 (`Not made: “<label>” changes words on a funds screen.` and the `To make it anyway` line), exit 3, file bytes and `overrides.json` unchanged [TRACE] | making the edit and warning afterwards |
| warned_edit_with_reason_is_recorded | S | `package(studio-engine) & binary(real_source) & test(=warned_edit_with_reason_is_recorded)` | 0 | 1 | the same edit with `--override "because"`: made; after today's output the line `  OVERRIDE: words on a funds screen (crates/mr-gui-ui/ui/round/send.slint): because`; the record has fields `id`,`path`,`kind`,`address`,`edit`,`reason`,`via`,`at`,`after` in that order, `via` `cli`, `at` the clock seam, `after` the sha256 of C5's extraction at the head [TRACE] | fields out of order, `via` missing |
| override_with_blank_reason_is_refused | S | `package(studio-engine) & binary(real_source) & test(=override_with_blank_reason_is_refused)` | 0 | 1 | `--override "  "` and `--override "--style"`: stdout `Not made: an override needs a reason. Say why after --override.`, exit 3, nothing written [TRACE] | accepting whitespace or the next option as a reason |
| override_reason_rules | S | `package(studio-engine) & binary(real_source) & test(=override_reason_rules)` | 0 | 1 | a reason with tabs and runs of spaces is stored folded to single spaces and trimmed; 500 characters pass (500 of `é`, 1000 bytes, also pass); 501 give `Not made: a reason is at most 500 characters.` exit 3 | counting bytes, or counting before the fold |
| override_without_finding_is_ignored | S | `package(studio-engine) & binary(real_source) & test(=override_without_finding_is_ignored)` | 0 | 1 | `--override "x"` on a Free edit: stdout byte-equal to the same edit without it, no record | a record or a message for a Free edit |
| several_findings_one_reason | S | `package(studio-engine) & binary(real_source) & test(=several_findings_one_reason)` | 0 | 1 | one edit with two kinds (`funds-words` and `warning-words`): refused output has the `Not made:` line and one `It also changes <phrase>.` line (STOP-4: kinds in the phrase-table order, so `funds-words` is on the `Not made:` line and `warning-words` follows; the row compares the lines as a list); with a reason: two records sharing `edit`, `reason`, `via`, `at` | one record per edit |
| overrides_json_and_override_lines | S | `package(studio-engine) & binary(real_source) & test(=overrides_json_and_override_lines)` | 0 | 1 | `--json` outcome has `"overrides": [{"path","kind","reason"}]`; ids run `o-1`,`o-2`; after Undo of the second the next gets `o-3` | reusing a freed id |
| warning_reworded_is_warned | S | `package(studio-engine) & binary(real_source) & test(=warning_reworded_is_warned)` | 0 | 1 | `text` on `TICK_OVERWRITE_FAILED` (`crates/refugium-words/src/wizard.rs`, Free) with `ok`: without `--override` exit 3 and no byte changed; with a reason made, one record of kind `warning-words`. RED at S3's RED commit (as on STUDIO_BASE): made, exit 0, a flag only [TRACE] | keeping the flag-only behaviour |
| warning_words_on_your_screen_stays_a_flag | S | `package(studio-engine) & binary(real_source) & test(=warning_words_on_your_screen_stays_a_flag)` | 0 | 1 | rewording a warning on a screen of yours: made without `--override`, today's `warning-words` flag, no record | Warned on Your screens |
| warning_hidden_on_your_screen_stays_a_flag | S | `package(studio-engine) & binary(real_source) & test(=warning_hidden_on_your_screen_stays_a_flag)` | 0 | 1 | hiding a warning on a screen of yours: made, today's flag, no record | Warned on Your screens |
| funds_words_of_a_shared_part_are_warned | S | `package(studio-engine) & binary(real_source) & test(=funds_words_of_a_shared_part_are_warned)` | 0 | 1 | words changed in a shared widget (file not in `[funds] files`) that shows on a funds screen: kind `funds-words` (SP-3.3); the same on a part that shows on no funds screen: Free | checking only the file list |
| undo_takes_the_override_record_away | S | `package(studio-engine) & binary(real_source) & test(=undo_takes_the_override_record_away)` | 0 | 1 | after Undo `overrides.json` is as before; Redo puts the record back [TRACE] | records kept outside the journal entry |
| core_edit_writes_a_core_work_order | S | `package(studio-engine) & binary(real_source) & test(=core_edit_writes_a_core_work_order)` | 0 | 1 | a words edit at a literal in a scratch Core file added to the project copy (`crates/refugium-view/src/p0_fixture.rs`; the test first asserts `find` lists that literal's place there): exit 2, the two lines of SP-4.4, `studio-exports/core/<date>-001/core-order.md` with the SP-4.4 text and the extra words line; nothing else changed [TRACE] | making the Free part of the edit |
| core_order_numbering_and_text | S | `package(studio-engine) & binary(real_source) & test(=core_order_numbering_and_text)` | 0 | 1 | a second order gets `002`; with folders `<date>-001` and `<date>-003` the next is `004`, after deleting `<date>-003` from `001`, `003`, `004` it is `005`, and a folder named `notes` is ignored (STOP-5); the date is the local date of the clock seam; `<path>` is the first Core place by path then line, `and <n> more` with more; one `In the core:` line per place; a non-words edit says `What would change: see the edit`; Review lists `<NNN> <label>` with its path | a date from the wall clock, one order per place, or the smallest free number |
| free_and_core_places_make_nothing | S | `package(studio-engine) & binary(real_source) & test(=free_and_core_places_make_nothing)` | 0 | 1 | a text "everywhere" with one Core place among Free places (E-5): exit 2, no Free file changed, one order | making the Free places |
| help_names_override | S | `package(studio-engine) & binary(real_source) & test(=help_names_override)` | 0 | 1 | the `mr-studio` help text names `--override` and the exit codes 2 and 3 (STOP-3: the row compares the paragraph and `Exit codes` line with the SP-4.5 help text, exactly) | a help text left as today's |
| studio_edit_does_not_take_in_a_hand_edit | S | `package(studio-engine) & binary(real_source) & test(=studio_edit_does_not_take_in_a_hand_edit)` | 0 | 1 | a plain file write to `round/send.slint`, then `style` on that file: its `made.json` entry unchanged and the zone check still gives `WARNED ... (hand)` [TRACE] | writing the entry unconditionally |
| made_json_follows_edits_and_undo | S | `package(studio-engine) & binary(real_source) & test(=made_json_follows_edits_and_undo)` | 0 | 1 | an edit sets the entry of each file it writes only if the bytes before equal the entry (no entry: the bytes at the base); `deleted` for a deleted file; `revert-path` and `confirm` set it whatever it held; a successful source merge sets it for each file both sides changed, under the edit condition; saved versions commit it; Undo and Redo restore it | entries not part of the journal entry |
| confirm_records_one_override_per_finding | S | `package(studio-engine) & binary(real_source) & test(=confirm_records_one_override_per_finding)` | 0 | 1 | a hand edit of a Warned file with two findings: `confirm PATH --override "WHY"` adds one record per finding with `after` its value in the project's files; for `hand` it also sets the `made.json` entry; `via` `cli` | one record per file |
| confirm_refusals | S | `package(studio-engine) & binary(real_source) & test(=confirm_refusals)` | 0 | 1 | `Nothing to confirm: <path> needs no override.` exit 1; on a Core path `<path> is in the wallet's core and cannot be kept. To put it back, run: mr-studio revert-path <path>` exit 1 | confirming a Core path |
| revert_path_puts_the_file_back | S | `package(studio-engine) & binary(real_source) & test(=revert_path_puts_the_file_back)` | 0 | 1 | puts the file back as at the base commit as one undoable edit; a file not in the base is deleted (entry `deleted`); on a Core path it works, and `undo` then prints `<path> is in the wallet's core, so “Put <path> back as it was” can't be undone. Nothing was changed.` and exits 1, the file and `history` unchanged (SP-4.4) | reverting to the saved version instead of the base |
| revert_path_refusals | S | `package(studio-engine) & binary(real_source) & test(=revert_path_refusals)` | 0 | 1 | `<path> is as it was.` exit 1; `Studio's own records cannot be put back this way.` for `.studio/x`; `<path> is not a file of this project.` for a folder, a path outside the project, and a path in neither the files nor the base; all exit 1 | reverting `.studio/**` |
| record_approves_only_its_content | S | `package(studio-engine) & binary(real_source) & test(=record_approves_only_its_content)` | 0 | 1 | a line of `crates/mr-gui/src/save_load.rs` changed by a plain file write and confirmed with a reason (zone check PASS), then another line changed: `WARNED crates/mr-gui/src/save_load.rs (secret)` [TRACE] | an `after` that is not compared |
| zone_verb_lines | S | `package(studio-engine) & binary(real_source) & test(=zone_verb_lines)` | 0 | 1 | `zone PATH...` prints one line per path (`<path>: free`, `<path>: warned (<kind>)`, `<path>: core`, and `<path>: not code` for `.studio/overrides.json`, STOP-2) and exits 0 | a different line form |
| overrides_verb_output | S | `package(studio-engine) & binary(real_source) & test(=overrides_verb_output)` | 0 | 1 | `overrides` prints one line `<edit> — <phrase>: <reason>` per record, exit 0; `overrides --json` prints the records of `overrides.json` as the array; with no record `overrides` prints `None.` and `overrides --json` prints `[]` (STOP-4) | JSON that is not the file's array |
| help_names_the_new_verbs | S | `package(studio-engine) & binary(real_source) & test(=help_names_the_new_verbs)` | 0 | 1 | help names `zone`, `overrides`, `confirm`, `revert-path` (STOP-3: their SP-4.5 help lines, exactly, each after the line the spec names) | a verb missing from help |
| funds_screens_come_from_the_manifest | S | `package(studio-engine) & binary(real_source) & test(=funds_screens_come_from_the_manifest)` | 0 | 1 | `screens --json` has `funds` true for the 37 ids and false for the 29 of SP-5; the 14 and the 7 as listed; a screen of yours is never funds; a copy is funds if its source is [TRACE]; plan leg: with one id moved from `funds.screens` to `funds.not_screens` in the copy's manifest, that screen's `funds` is false | the old word list |
| unclassified_screen_refuses_the_project | S | `package(studio-engine) & binary(real_source) & test(=unclassified_screen_refuses_the_project)` | 0 | 1 | an Original screen in neither list: exit 1 with `The base does not say whether screen <id> is a funds screen. (studio-base.toml, [funds])` [TRACE] | defaulting an unlisted screen to not-funds |
| funds_function_and_word_list_are_gone | S | `package(studio-engine) & binary(real_source) & test(=funds_function_and_word_list_are_gone)` | 0 | 1 | `git grep -nE "fn funds\(|FUNDS_WORDS" -- studio/engine/src` prints nothing after; before it prints the definition and its calls; the text `FUNDS` at `export.rs:28` is byte-equal | a kept fallback |
| your_screen_registers_skin_side | S | `package(studio-engine) & binary(real_source) & test(=your_screen_registers_skin_side)` | 0 | 1 | `new-screen`: of the project's source files only files under `ui/yours/` change (`.studio/` records aside) (the new file and the registry line and import in `host.slint`); `route.rs`, `shell.rs`, `bridge.slint` byte-equal [TRACE] | registering in Route as today |
| promote_screen_is_warned_and_registers_route | S | `package(studio-engine) & binary(real_source) & test(=promote_screen_is_warned_and_registers_route)` | 0 | 1 | without a reason exit 3; with one, one record per (path, kind) finding: 5 on a later promote, 7 on the first (it also writes `ui/yours/back.slint`), and today's edits; the registry line is gone and `YourScreens.open("<id>")` became `YourRoutes.open(Route.<id>)` everywhere; refused with exit 1 before the Warned question, also without `--override`: an unknown id `nope` gives `There is no screen “nope”.`, an Original screen and a screen promoted before give `“<name>” is in the app's own screens already.`, nothing written (STOP-6) [TRACE] | one record for the whole promote |
| promote_follows_the_manifest_paths | S | `package(studio-engine) & binary(real_source) & test(=promote_follows_the_manifest_paths)` | 0 | 1 | with `screens.route_file`, `screens.router_file`, `ui.route_enum`, `ui.router` pointing at copies of those files elsewhere (other file names), promote edits those copies and the texts naming `route.rs`/`shell.rs` (the last row of SP-7.2) name the copies' file names; with `ui.yours_host` and `ui.yours_dir` moved, `new-screen` registers in the moved host, and its file's import of the route enum is the relative path from `ui.yours_dir` to `ui.route_enum` | hard-coded `route.rs` |
| registry_screens_are_listed_shown_and_reached | S | `package(studio-engine) & binary(real_source) & test(=registry_screens_are_listed_shown_and_reached)` | 0 | 1 | each registry line of `host.slint` is a screen in `screens` (id, route `<id>`, kind `main`, `yours` true, the component address); shots set `YourScreens.current`; `reach` reports each `YourScreens.open("<id>")` button as a way in | listing only unpromoted screens by Route |
| help_names_promote_screen | S | `package(studio-engine) & binary(real_source) & test(=help_names_promote_screen)` | 0 | 1 | help names `promote-screen` (its two SP-4.5 help lines, exactly, after the `rename-screen` line, STOP-3) | verb missing from help |
| build_refuses_on_zone_check_failure | S | `package(studio-engine) & binary(real_source) & test(=build_refuses_on_zone_check_failure)` | 0 | 1 | `build` of a version with a CORE change prints `Not built: the zone check failed.` then the problem line, exit 2; with only a WARNED change exit 3 [TRACE] | one exit code for both |
| build_advice_can_be_followed | S | `package(studio-engine) & binary(real_source) & test(=build_advice_can_be_followed)` | 0 | 1 | a hand edit saved as `v1`: `build v1` prints the `confirm` line and `Then save the version again (mr-studio save "v1") and build it.`; after one more edit, the `This version is not the project as it is now.` line and no `confirm` line; each followed as printed, `build v1` gets past the zone check [TRACE] | printing the confirm line for an old version |
| hand_reworded_warning_refuses_build | S | `package(studio-engine) & binary(real_source) & test(=hand_reworded_warning_refuses_build)` | 0 | 1 | `TICK_OVERWRITE_FAILED` reworded in `crates/refugium-words/src/wizard.rs` by a plain file write: `build` exits 3 with `WARNED crates/refugium-words/src/wizard.rs (hand)`; after `confirm` with a reason the zone check last line is PASS [TRACE] | judging a Free words file by constructs only |
| overrides_show_in_report_and_exports | S | `package(studio-engine) & binary(real_source) & test(=overrides_show_in_report_and_exports)` | 0 | 1 | one record: `report.md` has `## Overrides: Warned edits made anyway, with the reason given` with its line, then `## Zone check`; `work-order.md` and `todo.md` have `## Overrides in this build` with the same line; no record: `None.` [TRACE] | a section missing from `todo.md` |
| zone_check_could_not_run | S | `package(studio-engine) & binary(real_source) & test(=zone_check_could_not_run)` | 0 | 1 | script exit 2 or 3, the script missing at the base, and `python3` missing (PATH emptied): `Not built: the zone check could not run (<last stderr line or the reason>).` exit 1; an export header line `zone check: could not run`; a script exit 1 with problem lines is the failed-check path | mapping by the script exit status |
| exports_carry_the_zone_line | S | `package(studio-engine) & binary(real_source) & test(=exports_carry_the_zone_line)` | 0 | 1 | every export header holds the script last line (`zone check: PASS (...)`) | header only in the build report |
| zone_move_needs_confirm | S | `package(studio-engine) & binary(real_source) & test(=zone_move_needs_confirm)` | 0 | 1 | after a merge-in moves a file to Warned: Review line `Now needs a reason: <path> is Warned in the newer source.`, build exit 3, `confirm` clears it; a file moved to Core: line `Now in the core: <path>. Take your edits back (revert-path) or ask the wallet team (a core work order was written).`, one order per path, build exit 2 until `revert-path`; a path that moved to Free keeps its records; a Warned file changed on both sides needs `confirm` again; the order for the Core path has `Asked in Studio: edits made before this file moved into the core`, one `In the core: <path> (<crate>)` line with no line number, the diff, and the `Why Studio cannot keep it:` line of SP-9 E-1 (STOP-7) [TRACE]; plan leg: `undo` of a Studio edit of that file made before the merge-in prints the SP-4.4 line `<path> is in the wallet's core, so “<label>” can't be undone. Nothing was changed.`, exit 1, nothing written | checking at the old base, or a made-up line number |
| old_project_is_look_only | S | `package(studio-engine) & binary(real_source) & test(=old_project_is_look_only)` | 0 | 1 | a project with no `studio-base.toml` at its base: every editing verb, `build` and the exports print the E-4 text and exit 1, nothing changed; `screens`, `find` and the other read verbs work | refusing read verbs too [TRACE] |
| merge_in_of_an_old_project_makes_it_normal | S | `package(studio-engine) & binary(real_source) & test(=merge_in_of_an_old_project_makes_it_normal)` | 0 | 1 | after a successful merge-in that brings a manifest, edits work and E-1 applies; a project whose Your screens edited `crates/refugium-view/src/route.rs` cannot merge and stays look-only | staying look-only after a merge |
| hand_change_review_line_and_refusal | S | `package(studio-engine) & binary(real_source) & test(=hand_change_review_line_and_refusal)` | 0 | 1 | a plain write to a Free file: Review line `Changed outside Studio: <path>. Studio cannot check this change part by part; say why to keep it.`, build exit 3 until `confirm` or `revert-path` | no Review line |
| agent_run_headless_follows_the_cli_rules | S | `package(studio-engine) & binary(real_source) & test(=agent_run_headless_follows_the_cli_rules)` | 0 | 1 | with `STUDIO_NO_RUST_CHECK=1`: Warned edit without `--override` exit 3 and nothing changed; with a reason made, `via` `cli`; Core edit exit 2 and an order; no zone step is skipped | the variable skipping zone steps |
| warned_dialog_text_is_the_spec_text | S | `package(studio-engine) & binary(real_source) & test(=warned_dialog_text_is_the_spec_text)` | 0 | 1 | the engine function the window calls returns title `Are you sure?`, the text with `<label>` and `<phrase>` per kind (second kind `It also changes <phrase>.`), `Why?`, `Make it anyway` disabled until a reason is typed with hint `Say why first.`, `Cancel`; the three new labels `Kept the changes to <path>`, `Put <path> back as it was`, `Put the screen “<name>” in the app's own screens`; all nine phrases of SP-4.2 | phrase typos in the window only |
| review_groups_list_overrides_and_core_orders | S | `package(studio-engine) & binary(real_source) & test(=review_groups_list_overrides_and_core_orders)` | 0 | 1 | Review rows: group `Overrides`, row `<edit> — <phrase>: <reason>` with the path under it and the part address (a row without an address selects nothing); group `Core work orders`, row `<NNN> <label>` with its path | rows without the path |
| review_lines_for_zone_moves | S | `package(studio-engine) & binary(real_source) & test(=review_lines_for_zone_moves)` | 0 | 1 | the E-1 and E-8 Review lines (as in `zone_move_needs_confirm` and `hand_change_review_line_and_refusal`) are what the Review function returns | lines built in the window only |
| window_walk_on_a_hidden_display | X | `scripts/studio-p0-walk.sh <out dir>` (drives `scripts/studio-xvfb.sh`, a hidden Xvfb; never :0) | 1 | 0 | steps, each judged from the project's state, never from pixels: (1) the wording of one text on the Send screen changed in the window (ST-7's edit: a string literal of `round/send.slint`),  `Make it anyway` clicked with no reason: `mr-studio overrides --json` prints `[]` and the file is unchanged; (2) a reason typed, clicked: one record, `via` `window`, the file changed; (3) another change of that text, `Cancel`: no new record, the file unchanged; (4) a words edit at a literal of the scratch Core file `crates/refugium-view/src/p0_fixture.rs` added to the project copy beforehand (as in `core_edit_writes_a_core_work_order`): `studio-exports/core/<date>-001/core-order.md` exists and the `studio-xvfb.sh log` holds the SP-4.4 `Not made:` line; (5) This screen > `Put it in the app's own screens` with a reason: seven records; a shot of each step saved in `<out dir>` for the reviewer; prints `ok walk: <n>` or `FAIL walk: <n>` per step, exit 0 when all pass, 1 otherwise, 2 bad usage, 3 cannot run (no Xvfb); RED: the window has no dialog, `FAIL walk: 1`, exit 1 | a dialog whose button is never grey |
| readme_names_every_new_verb_and_exit_code | X | `P0_BUILT=1 STUDIO_WT=<a worktree of STUDIO_BRANCH> scripts/plan-gate-studio-p0.sh readme design/PLAN_studio_factory_p0.md design/SPEC_studio_factory_p0.md` (greps `studio/README.md` for each verb of SP-4.5, `--override` and the exit codes 2 and 3) | 1 | 0 | eight lines `FAIL readme: names no <token>` (six tokens) and `FAIL readme: does not say exit 2` / `exit 3`, exit 1; GREEN: `readme: checked`, exit 0 | a README that lists verbs but not exit 2 and 3 |
| core_words_are_moved_or_listed | S | `package(studio-engine) & binary(real_source) & test(=core_words_are_moved_or_listed)` | 0 | 1 | the engine text index over `words.dirs` minus fixtures: every literal in a Core path is in `studio/engine/tests/p0_kept_words.tsv` (file, value, count, the marker the words test of SP-2.7 gives it), and every listed literal fails the words test (the row runs `scripts/p0-invariants.sh words --list` from the base, as the zone script is run); RED on a tree before W6: 2,025-order count unlisted | a kept list that is not compared to the index |
| words_moved_format_strings_take_str_or_display | W | `package(refugium-words) & binary(move_rule) & test(=words_moved_format_strings_take_str_or_display)` | 0 | 1 | every `pub fn` of the crate whose name is not in the list the RED commit writes into the test (the crate's `pub fn` names at W6's base, WALLET_MAIN when W6 is cut, from `git grep`) has parameters only of type `&str` or `impl std::fmt::Display`; RED: one planted `pub fn f(n: u64)` added in the RED commit fails, removed in GREEN | a moved fn taking a view type |

TRACE rows in the table above: the 29 of SP-12 (their names are exact; `p0_literals_unchanged` and `p0_goldens_untouched` show RED on
the planted change and pass on the base). Plan legs are inside the `RED reason` cell after "plan leg:".

## Mutant ledger for the zone script (each run once against the self-test and the `zx_` rows, shown failing the named row)

| id | wrong implementation | caught by |
|---|---|---|
| M1 | `//` inside a string literal read as a comment | zx_comments_removed_strings_kept |
| M2 | `after` taken from the base file | ST-20 |
| M3 | a rename counts only the new path | zx_rename_counts_both_paths |
| M4 | `made.json` ignored | ST-14, ST-15 |
| M5 | `.studio/**` counted as a change | zx_studio_records_are_ignored |
| M6 | the manifest read from `--head` | zx_manifest_read_at_base |
| M7 | `ShellBridge.navigate` counted in C3 | zx_c3_tokens_and_navigate (its `ShellBridge.navigate` leg) |
| M8 | `bridge` after hashes only the C2 blocks | zx_after_vectors |
| M9 | C5 counts `@image-url(` arguments | ST-21 |
| M10 | a record for the right path and kind but old `after` accepted | ST-17 |

## Vectors (zx_after_vectors runs the zone script on them; the plan gate stage `vectors` recomputes the hashes independently)

| input | compact JSON | after |
|---|---|---|
| C1, file with no `enum Route` | `[""]` | 055539df4a0b804c58caf46c0cd2941af10d64c1395ddd8e50b5f55d945841e6 |
| C4 members `Route.b`, `Route.a` | `["Route.a","Route.b"]` | 5852ba28839fb88b2bc1d050cde34efebbdd9c4d98b290088cb3feb23ab28004 |
| `bridge`, no C2 blocks, no C3 tokens | `[[],[]]` | 643d5437104296e21d906ecb15b2c96ad278f20cfc4af53b12bb6069bd853726 |
| C5 literals `é`, `a` | `["a","é"]` | 91bd7b5d30b2d6b32212d31553dcaca2b9e172330cd6325f9476e3e0ac9028cd |
| `bridge`: C2 block `global SendBridge { x }`, C3 `SendBridge.b`, `SendBridge.a` | `[["global SendBridge { x }"],["SendBridge.a","SendBridge.b"]]` | 4df8735f3ada3400078b941b89e6fb7098d2b3ef7e4d7904f0c3bdf14935050e |

A deleted file's `after` is the word `deleted` (not a hash); that case is `zx_deleted_file_after`.

## Plan-decided tool details (not product points; the reviewer checks them)

- **Literal extractor** (`scripts/p0-invariants.sh literals`, Python 3 standard library). It lexes every `*.rs` file under the
  named directories: line and nested block comments skipped; normal, raw (`r"`, `r#"`), byte (`b"`, `br"`) and C strings are
  literals; a char literal (`'a'`, `'\n'`, `'\u{..}'`) is not; a lifetime is not. The value is the source text between the
  delimiters, escapes unprocessed (a move changes no spelling). The multiset counts every literal, in `#[cfg(test)]` code too.
  A directory that does not exist yet contributes nothing (W1 to W3 run with `refugium-words` or `refugium-bridge` absent).
  The base side reads `git show P0_BASE:<path>`; the head side reads the working tree.
- **`names`** compares public `const`, `static` and `fn` names of the ten `texts.rs` files and `BUTTON_LABEL` at P0_BASE with
  the same files plus their words file now; an item must be in exactly one.
- **`rename`** uses `git diff -M --name-status P0_BASE HEAD` over the 55 paths of SP-2.1: each must be `R100` to its
  `crates/mr-gui-ui/ui/` path, except the two files W4 edits (`shell.slint`, `app.slint`), which from W4 on must be `R` with
  any score to the same new path, their diff against P0_BASE exactly the lines SP-6 adds.
- **Override ids** (SP-4.2 "never reused in a project"): the next number is kept in `.studio/undo/next-override` (outside
  every journal entry, so Undo and Redo leave it; never committed); when it is missing it is one more than the highest
  `o-<n>` in `.studio/overrides.json`.
- **`scripts/p0-invariants.sh`** usage: `STAGE` one of `goldens`, `literals`, `rename`, `names`, `words`, `all`, or
  `--self-test`; exit 0 pass, 1 a check failed, 2 bad usage, 3 cannot run (git, python3 or P0_BASE missing). Built in W1
  with every stage (`names` and `words` pass while nothing has moved); `all` runs the five stages from W1 on.
- **Words move rule check** (`words_files_follow_the_move_rule`) reads source text line by line: top-level items only, outside
  `#[cfg(test)]`; it refuses `crate::`, `super::`, `self::`, any `use` of a non-`std`/`core`/`alloc` path and any item not `pub`.
  Which item stays because a literal of it fails SP-2.7's words test is the stage `words` (W2, W6) and `p0_kept_words.tsv` (S11).
- **Words test** (`scripts/p0-invariants.sh words`, Python 3 standard library, SP-2.7). It lexes as `literals` does. For
  every literal of `crates/refugium-words/src` it prints `FAIL words: <path>:<line> <marker> <literal>` when a marker
  applies (exit 1), else nothing; last line `words: <n> literals, all words` (exit 0). With `--list DIR` it prints
  `<path>\t<line>\t<marker or words>\t<literal>` for every literal under DIR (W6 and the S11 list use it). `<v>` is the
  literal's source text between its delimiters with every `\{[^{}]*\}` removed; markers in this order, first that applies:
  `path` `(^|[^A-Za-z])m/|[0-9]+[h']/|/[0-9]+[h']`; `script` `\b(wsh|wpkh|tr|sh|pkh|pk|pk_k|pk_h|multi|sortedmulti|multi_a|sortedmulti_a|and_v|and_b|and_n|or_b|or_c|or_d|or_i|andor|thresh|after|older|sha256|hash256|ripemd160|hash160|addr|raw|rawtr|combo)\(`;
  `chain` whole `<v>` `(?i)bitcoin|main|mainnet|test|testnet|testnet3|testnet4|signet|regtest`; `command`
  `(^|[\s(\[])--?[a-z]|\b(mnemonic|mr|md|mk|mr-gui|mr-studio|bitcoin-cli|bitcoind) ([a-z][a-z0-9-]* )?--?[a-z]|^[a-z]+(-[a-z0-9]+)+( |$)`;
  `file` `://|\.(json|toml|psbt|txt|md|rs|slint|png|svg|csv|tsv|conf|log|dat|sqlite|lock)\b|<!DOCTYPE|</?(html|head|body|meta|title|p|div|span|br|hr|table|tr|td|th|ul|ol|li|a|img|style|pre|code|h[1-6])\b[^>]*>`;
  `key` `^\s*<[^<>]+>\s*$|\b[a-z][a-z0-9]*_[a-z0-9_]+\b`; `id` `^\s*([A-Z]{1,6}(-[A-Z0-9]+)+|§[0-9][0-9.]*( step [0-9]+)?)\s*$`; `token` `<v>` trimmed
  holds no space and does not match `^[A-Z][a-z’']+[.!?…:]?$`; `list` the literal's line holds `"` `,` `"` (two literals
  separated by a comma), or the line begins with the literal and the line before begins with `[`; `compared` the text
  before the literal on its line ends with `==`, `!=` (then optional `&`), `#[...`, `matches!(<x>, ` or the `(` of
  `starts_with ends_with contains strip_prefix strip_suffix find rfind split split_once splitn rsplit rsplit_once rsplitn replace replacen
  trim_matches trim_start_matches trim_end_matches get eq matches var var_os new arg args join from with_extension
  set_extension env`, or the text after it starts with `=>`, `|`, `==` or `!=`, or the literal lies before the first `=>` of its line (a match-arm pattern such as `(_, None, "Done") =>`), or it is the whole value of a `const` or
  `static` whose name appears so on a line of `crates/*/src/**/*.rs`, or its `<v>` equals the `<v>` of a literal under `crates/*/src` to which `compared` applies by any of these means (a label or key stays with the literal that matches it). Self-test cases (in `--self-test`), one per marker
  and three words: kept `"m/86h/1h/0h"` path, `"wsh(sortedmulti({},{}))"` script, `"testnet4"` chain,
  `"Try starting it with --software-render."` command, `"delta-blocks 52560"` command, `"<!DOCTYPE html>"` file,
  `("<row title>", x)` key, `"T-GR-01"` id, `("§8 step 2", X)` id, `"libX11"` token, `["Vpub", "Upub"]` list, `"Heir" => 1` (the first of `match k { "Heir" => 1, _ => 0 }`) compared, `("mr repair", _) => {` compared; words `"Recheck balance"`, `"Send"`, `"{e_title} opens to your heirs on {date}."`.
  Measured on bc15dcf5 (architect probe): it keeps 39 of the 668 constants of the ten `texts.rs` files and 964 of the
  2,025 other literals of `crates/refugium-view/src`, and keeps each of the five literals SP-2.7 names.

## Test seams

- **Wallet scripts** read git objects only (`git show P0_BASE:...`); no network, no home directory. Plants are made in a
  scratch worktree under the builder's scratch directory, never `/tmp`.
- **gui_tests rows** use the existing headless harness in `rw:crates/mr-gui/tests/common/mod.rs:156@bc15dcf5`; `yours_host.rs`
  is registered in `crates/mr-gui/tests/all.rs` (a 66th module). Nothing reaches a node, a cookie or the network.
- **Studio rows** run in the Studio workspace (`cd studio`), project copies under `CARGO_TARGET_TMPDIR`. A row that needs an
  exit code runs the built `mr-studio` binary (`CARGO_BIN_EXE_mr-studio`) with `HOME` and `XDG_*` pointed into its scratch
  directory and `STUDIO_NO_RUST_CHECK=1` where it does not test the check. Rows that call the zone script run the copy made by
  `git show <base>:scripts/studio-zone-check.sh`.
- **Clock seam (plan-decided):** the engine reads `STUDIO_NOW` (`YYYY-MM-DDTHH:MM:SSZ`) in builds with `debug_assertions` for
  the record's `at` and the order folder's date (the date part, taken as the local date); a release build ignores it.
- **Window:** the window crate has no test harness at 3cae2d6f. Its texts and rows come from engine functions (rows
  `warned_dialog_text_is_the_spec_text`, `review_*`); the Slint wiring is walked by `scripts/studio-p0-walk.sh` (through
  `scripts/studio-xvfb.sh`) on a hidden display (row `window_walk_on_a_hidden_display`), never on the real desktop. Its
  click coordinates are constants at the top of the script, read by the builder from a `studio-xvfb.sh shot` at S9 and
  shown with that shot in the S9 report.
- **Core fixture:** `core_edit_writes_a_core_work_order` adds `crates/refugium-view/src/p0_fixture.rs` to the project copy only,
  so the row keeps its meaning after W6 moves words.

## Tests that change (rule per file: rewrite in the RED commit of the step; delete only when a named row replaces it; no golden is re-blessed)

Wallet (SP-11.1). `before` and `after` are match counts (1 and 1: the test stays); the RED commit holds the path edit, which fails
before the move.

| test | line | filter | before | after | step | edit |
|---|---|---|---|---|---|---|
| round_screens::route_all_is_the_ui_route_enum | W | `binary(gui_tests) & test(=round_screens::route_all_is_the_ui_route_enum)` | 1 | 1 | W1 | paths; meaning kept |
| grid_behaviour::dashvis_move_soon_shield_ground_is_dark_on_paper | W | `binary(gui_tests) & test(=grid_behaviour::dashvis_move_soon_shield_ground_is_dark_on_paper)` | 1 | 1 | W1 | path |
| moh_gui::moh_w_unix_1_approve_route_shows_no_unix_time | W | `binary(gui_tests) & test(=moh_gui::moh_w_unix_1_approve_route_shows_no_unix_time)` | 1 | 1 | W1 | path |
| motion::g4_disabled_ice_button_shows_not_allowed_cursor | W | `binary(gui_tests) & test(=motion::g4_disabled_ice_button_shows_not_allowed_cursor)` | 1 | 1 | W1 | path |
| selectable_drag::only_wallet_reordering_changes_mouse_drag_pan | W | `binary(gui_tests) & test(=selectable_drag::only_wallet_reordering_changes_mouse_drag_pan)` | 1 | 1 | W1 | path |
| selection_paste::selectable_text_middle_click_keeps_value | W | `binary(gui_tests) & test(=selection_paste::selectable_text_middle_click_keeps_value)` | 1 | 1 | W1 | path |
| w2_sitting_wiring::continue_sitting_callback_gone_command_names_approval | W | `binary(gui_tests) & test(=w2_sitting_wiring::continue_sitting_callback_gone_command_names_approval)` | 1 | 1 | W1 | path |
| screenshots::screens_match_their_goldens_at_scale_1 | W | `binary(gui_tests) & test(=screenshots::screens_match_their_goldens_at_scale_1)` | 1 | 1 | W1 | `render` path; goldens untouched |
| screenshots::screens_match_their_goldens_at_scale_1_5 | W | `binary(gui_tests) & test(=screenshots::screens_match_their_goldens_at_scale_1_5)` | 1 | 1 | W1 | same |
| screenshots::screens_match_their_goldens_at_scale_2 | W | `binary(gui_tests) & test(=screenshots::screens_match_their_goldens_at_scale_2)` | 1 | 1 | W1 | same |
| w2_sitting_deleted | W | `package(refugium-view) & binary(w2_sitting) & test(=w2_sitting_deleted)` | 1 | 1 | W1 | also refuses `crates/mr-gui-ui/ui/sitting.slint` |
| moh_texts_name_root_1_and_seed_pages | W | `package(refugium-view) & binary(moh_walk) & test(=moh_texts_name_root_1_and_seed_pages)` | 1 | 1 | W1, W2, W3 | `mr-gui/ui` becomes `mr-gui-ui/ui` (W1); adds `refugium-words/src` (W2) and `refugium-bridge/src` (W3) |
| grid_behaviour::grid_variant_explainer_cites_boards | W | `binary(gui_tests) & test(=grid_behaviour::grid_variant_explainer_cites_boards)` | 1 | 1 | W2 | reads the old `texts.rs` plus `refugium-words/src/grid.rs` |
| moh_restore_page_named_and_headlined | W | `package(refugium-view) & binary(moh_restore) & test(=moh_restore_page_named_and_headlined)` | 1 | 1 | W2 | concatenation of words file and `texts.rs` |
| w2_texts_unique | W | `package(refugium-view) & binary(w2_sitting) & test(=w2_texts_unique)` | 1 | 1 | W2 | same |
| rv_sitting_page_texts_new_w2_si | W | `package(refugium-view) & binary(w2_sitting) & test(=rv_sitting_page_texts_new_w2_si)` | 1 | 1 | W2 | same |
| no_timer_in_node_or_models | W | `package(refugium-node) & binary(jobs) & test(=no_timer_in_node_or_models)` | 1 | 1 | W2, W3 | scans `refugium-words/src` (W2) and `refugium-bridge/src` (W3); `files.len() > 10` stays; I-4: the RED commit plants `Instant::now()` in each new crate in a scratch copy and the widened test fails |

Helpers edited in W1's RED commit (the path edits of SP-11.1; no row of their own, every test that calls them must pass
at W1 GREEN): rw:crates/mr-gui/tests/common/mod.rs:156@bc15dcf5 (`faces`), rw:crates/mr-gui/tests/dashboard_behaviour.rs:665@bc15dcf5
(`set_width`), rw:crates/mr-gui/tests/grid_behaviour.rs:330@bc15dcf5 (`GRID_SRC`), rw:crates/mr-gui/tests/round_screens.rs:806@bc15dcf5
(`round_sources`), :2100 (`look_of`), :4418, rw:crates/mr-gui/tests/screenshots.rs:25@bc15dcf5 (`render`),
rw:crates/mr-gui/tests/selectable_drag.rs:286@bc15dcf5 (`sources_holding`) and rw:crates/mr-gui/tests/theme_tokens.rs:16@bc15dcf5
(`ui_dir`). Any other wallet test that fails at a wallet GREEN and is not named in this section is a STOP (W4's new
`host.slint` is read by the scanning tests `theme_tokens` and `selectable_drag`: a failure there is a STOP too).

Studio (SP-11.2, plus the tests the grep at 3cae2d6f found beyond it: the last six rows). `real_source.rs` has 69 tests at 3cae2d6f.

| test | line | filter | before | after | step | edit |
|---|---|---|---|---|---|---|
| a_new_screen_is_one_of_your_screens_and_undo_gives_back_every_byte | S | `package(studio-engine) & binary(real_source) & test(=a_new_screen_is_one_of_your_screens_and_undo_gives_back_every_byte)` | 1 | 1 | S6 | asserts the registry line in `host.slint`; `route.rs` and `shell.rs` byte-equal (replaces the `ALL: [Route; 28]` assertions at :1513-1525) |
| deleting_a_new_screen_gives_back_the_source | S | `package(studio-engine) & binary(real_source) & test(=deleting_a_new_screen_gives_back_the_source)` | 1 | 1 | S6 | `YourScreens.open("<id>")` and string back slots |
| a_button_wired_to_a_screen_of_yours_opens_it_and_deleting_it_unwires_and_flags | S | `package(studio-engine) & binary(real_source) & test(=a_button_wired_to_a_screen_of_yours_opens_it_and_deleting_it_unwires_and_flags)` | 1 | 1 | S6 | same |
| renaming_a_screen_changes_every_name_and_keeps_its_wiring_and_notes | S | `package(studio-engine) & binary(real_source) & test(=renaming_a_screen_changes_every_name_and_keeps_its_wiring_and_notes)` | 1 | 1 | S6 | same |
| back_goes_back_through_every_screen_it_came_through | S | `package(studio-engine) & binary(real_source) & test(=back_goes_back_through_every_screen_it_came_through)` | 1 | 1 | S6 | same |
| wiring_is_flagged_when_the_button_did_work | S | `package(studio-engine) & binary(real_source) & test(=wiring_is_flagged_when_the_button_did_work)` | 1 | 1 | S3 | refused without `--override` (Warned `bridge`); with a reason made and recorded |
| hiding_a_warning_is_flagged_and_showing_it_takes_the_flag_away | S | `package(studio-engine) & binary(real_source) & test(=hiding_a_warning_is_flagged_and_showing_it_takes_the_flag_away)` | 1 | 1 | S3 | the same for `warning-hidden` |
| program_text_changes_here_and_everywhere | S | `package(studio-engine) & binary(real_source) & test(=program_text_changes_here_and_everywhere)` | 1 | 1 | S3 | "here" is a Free words file (`refugium-words/src/shell.rs`); Warned and Core places get the new rows |
| a_work_order_on_a_funds_screen_says_look_only | S | `package(studio-engine) & binary(real_source) & test(=a_work_order_on_a_funds_screen_says_look_only)` | 1 | 1 | S5 | assertions on `export::funds` (:2982-2983) become assertions on the manifest list (round-send funds, tour not) |
| names_the_program_reads_by_are_not_offered_as_words | S | `package(studio-engine) & binary(real_source) & test(=names_the_program_reads_by_are_not_offered_as_words)` | 1 | 1 | S1 | walks `words.dirs` instead of two literal directories (:934) |
| a_copied_step_scrolls_with_margins_and_has_back_and_continue | S | `package(studio-engine) & binary(real_source) & test(=a_copied_step_scrolls_with_margins_and_has_back_and_continue)` | 1 | 1 | S6 | found by grep (names `YourScreens`): expected to change with the registry; STOP if it fails otherwise |
| art_goes_in_changes_and_comes_out | S | `package(studio-engine) & binary(real_source) & test(=art_goes_in_changes_and_comes_out)` | 1 | 1 | S1 | found by grep (names `mr-gui/ui`): path via the manifest |
| words_that_may_come_from_several_places_are_never_guessed | S | `package(studio-engine) & binary(real_source) & test(=words_that_may_come_from_several_places_are_never_guessed)` | 1 | 1 | S1 | found by grep (names `texts.rs`): the `words.prefer` rule |
| a_work_order_lists_every_visible_difference_of_a_redesigned_copy | S | `package(studio-engine) & binary(real_source) & test(=a_work_order_lists_every_visible_difference_of_a_redesigned_copy)` | 1 | 1 | S5 | found by grep (names `funds`) |

The helper `project()` (rw:studio/engine/tests/real_source.rs:30@3cae2d6f) changes in S1: it copies `crates/mr-gui-ui/ui`,
`crates/mr-gui/src`, `crates/refugium-view/src`, `crates/refugium-words/src`, `crates/refugium-bridge/src` and
`studio-base.toml`. The helper `leaks()` (rw:studio/engine/tests/real_source.rs:1814@3cae2d6f) changes in S6: its `nav`
accepts `{ YourScreens.back(); }`, `{ YourScreens.open("<id>"); }`, `{ YourScreens.leave(Route.<name>); }`,
`{ YourRoutes.back(); }` and `{ YourRoutes.open(Route.<name>); }` (after a promote, SP-6) and `{ ShellBridge.navigate(Route.<name>); }`,
and no longer `{ YourScreens.open(Route.`; its five callers keep their assertions. Any other test of the suite that fails
at a Studio GREEN and is not named here is a STOP (the grep above is a guide, not a proof).

## Phase gate commands (each step's GREEN, run once to a file and grepped)

Wallet steps: `cargo nextest run --locked --workspace --exclude mr-gui-ui` (CI `linux`); `bash scripts/check-unwrap-deny.sh`;
`scripts/p0-invariants.sh all` (from W1); `cargo clippy --locked --workspace --all-targets -- -D warnings` (the CI `clippy`
job's flags are read from `.github/workflows/ci.yml` by the builder); the PR's CI green on its head (jobs of SP-1 item 2,
`regtest`, `recovery` and the Windows jobs run there). W5 adds `scripts/studio-zone-check.sh manifest`,
`scripts/studio-zone-check.sh --self-test` and `scripts/studio-zone-check-test.sh all`.
Studio steps: `cd studio && cargo nextest run --locked -p studio-engine` and, for S9 and S10, the walk and the grep rows.
At every Studio step the product workspace is untouched (`scripts/studio-check.sh` stays green after the S0 merge).

## Open STOPs (all seven decided by the architect, 2026-12-20: agent-reports/architect-plan-studio-p0-stops-1220.md)

- **STOP-1** Decided (spec erratum, SP-7 and SP-8): one fixed `<reason>` per refusal. Every row that names a
  `studio-base.toml:` refusal or a `MANIFEST` line compares the whole line with the SP-7 or SP-8 text. New row
  `zx_manifest_engine_refusals` (step W5): the `manifest` stage reports the SP-7 refusals too.
- **STOP-2** Decided (spec erratum, SP-4.5): `zone` prints `<path>: not code` for a path under `.studio/`.
- **STOP-3** Decided (spec erratum, SP-4.5): the help lines and paragraph are fixed in the spec; the help rows compare
  them exactly.
- **STOP-4** Decided (spec erratum, SP-4.2 and SP-4.5): kinds in the phrase-table order; findings, records and ids by
  path, then kind in that order; `overrides` with no record prints `None.` (`--json`: `[]`).
- **STOP-5** Decided (spec erratum, SP-4.4): one more than the highest number; a number is never used twice.
- **STOP-6** Decided (spec erratum, SP-4.5): exit 1 before the Warned question; `There is no screen “<SCREEN>”.`
  (today's text) or `“<name>” is in the app's own screens already.`
- **STOP-7** Decided (spec erratum, SP-4.4 and SP-9 E-1): `Asked in Studio: edits made before this file moved into the
  core`, `In the core: <path> (<crate>)` with no line number (`<crate>` or `workspace`), and the E-1
  `Why Studio cannot keep it:` line.

Notes for the controller (not STOPs): the TRACE row `zone_engine_and_script_agree` names ST-1..ST-20 while SP-8 has ST-21;
the plan adds ST-21 as a plan leg (its expected PASS is decided). Studio-line step S11 is the cross-check of W6; no wallet
phase needs Studio code.

## Implementer protocol and commit shape

One implementer, one step at a time, in the order of the Steps table. Per step: a RED commit (the step's rows, each shown failing for
its stated reason, output pasted in the report), then a GREEN commit (the rows pass; the FOLLOWUPS `owed-to-build` lines named in
the closure table are closed in it), then the phase gate command of the step. Wallet steps are one PR each off wallet main, class B
review; Studio steps are local commits on `STUDIO_BRANCH`, never pushed. A step that finds an undecided point STOPs and reports it.
Every commit names its model and id in the trailers. The stage `all` of the plan gate is rerun after any edit of this plan, as
`STUDIO_WT=<a worktree of STUDIO_BRANCH or STUDIO_BASE> scripts/plan-gate-studio-p0.sh all design/PLAN_studio_factory_p0.md design/SPEC_studio_factory_p0.md`
(without STUDIO_WT the `filters` stage fails); after the build add `P0_BUILT=1`.

## What the gate does not cover

See the header of `scripts/plan-gate-studio-p0.sh`. In short: it proves the plan's own structure, its cites and its counts at the
pinned commits, not that a test is the right test; the RED rows, the mutants, the self-test and the suites run at build time.
