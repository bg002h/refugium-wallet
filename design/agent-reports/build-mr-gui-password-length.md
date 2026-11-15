Authors: Claude Sonnet 5.5 (claude-sonnet-5-5) built and gated; Claude Haiku 5.5 (claude-haiku-5-5) pushed, opened the PR and wrote this report from the logs.

## Commits (origin/main..HEAD, before this report commit)
```
a74c852 spec: password fields take at most 100 characters
043aff7 fix: password fields refuse and clear a value over 100 characters
9277ccb test: RED rows for the password field limit (100)
```

## Files changed (origin/main..a74c852)
```
 crates/mr-gui/src/round_fields.rs          | 19 ++++++++++++
 crates/mr-gui/src/sitting/screen.rs        | 16 ++++++++--
 crates/mr-gui/tests/save_load_behaviour.rs | 47 ++++++++++++++++++++++++++++++
 crates/mr-gui/tests/sitting_screen.rs      | 39 +++++++++++++++++++++++++
 crates/mr-gui/ui/round/parts.slint         |  2 ++
 crates/mr-gui/ui/round/save_dialog.slint   | 13 ++++++++-
 crates/refugium-view/src/field_guard.rs    |  5 ++++
 design/FOLLOWUPS.md                        |  2 +-
 design/SPEC_ui_refugium_wallet.md          |  4 +++
 9 files changed, 143 insertions(+), 4 deletions(-)
```

## RED (9277ccb)
```
FAIL [   0.055s] (1/3) mr-gui::save_load_behaviour password_length_open_dialog_field_takes_100
FAIL [   0.066s] (2/3) mr-gui::sitting_screen password_length_sitting_passphrase_fields_take_100
FAIL [   0.097s] (3/3) mr-gui::save_load_behaviour password_length_save_dialog_fields_take_100
Summary [   0.097s] 3 tests run: 0 passed, 3 failed, 62 skipped
```

## GREEN (043aff7, a74c852)
```
PASS [   0.043s] (1/3) mr-gui::save_load_behaviour password_length_open_dialog_field_takes_100
PASS [   0.046s] (2/3) mr-gui::sitting_screen password_length_sitting_passphrase_fields_take_100
PASS [   0.093s] (3/3) mr-gui::save_load_behaviour password_length_save_dialog_fields_take_100
Summary [   0.093s] 3 tests run: 3 passed, 62 skipped
```

## Gate rows (rc)
```
1 fmt rc=0  
2 nextest-ws rc=0       Summary [  85.680s] 1109 tests run: 1109 passed (1 slow), 20 skipped
3 nextest-sitting rc=0       Summary [  86.003s] 361 tests run: 361 passed (1 slow), 19 skipped
4 doc rc=0  
5 clippy-ws rc=0  
6 clippy-sitting rc=0  
7 clippy-win rc=0  
8 deny rc=0  
9 codec rc=0  
10 codec-st rc=0  
11 sitting rc=0  
12 sitting-st rc=0  
13 unwrap rc=0  
14 unwrap-plant rc=0  
15 decision rc=0  
16 codedocs rc=0  
17 xvfb rc=0       Summary [  22.936s] 13 tests run: 13 passed, 0 skipped
18 w38 rc=0       Summary [  24.307s] 6 tests run: 6 passed, 0 skipped
19 regtest31 rc=0  
20 regtest26 rc=0  
21 clippy-regtest rc=0  
22 no-regtest-graph rc=0  
23 no-regtest-dep rc=0  
```

PR: #119 (draft, against main; not undrafted, not merged)

STOPs: none

Counts: 0C 0I 0M 0N (build report; no review by Brian's ruling)
