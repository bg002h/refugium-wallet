# Walk-2 PR 1 plan, r1 fold (`design/PLAN_walk2_pr1.md`, fold commit 4009d6c)

- Author: Opus, high effort, under Brian's autonomy grant (2026-10-21). Brief: coordinator
  `briefs/walk2-pr1-plan-r1-fold.md`. Input: `design/agent-reports/walk2-pr1-plan-r1.md`
  (0 C / 7 I / 5 M / 1 N, at fddd353; not edited).
- All seven Importants re-verified against the tree (48d9f8b code, Rust 1.88 std source,
  Slint 1.18.1 registry source) and folded. No spec text changed (no fix needs one). No
  new PROVISIONAL item.

## Findings

- I-1 (folded): verified, `node_screen.rs` L85-87 and L171-178 pass the system-only
  `resolve_default` to `begin_start_up` / `begin_connect`. "Names" (mr-gui) now says:
  `resolve_default(remembered: &[PathBuf])` calls `system_default_cookie_file_remembered`;
  `start` copies `ctl.node.remembered().to_vec()` and builds the closure over the copy;
  `install` uses `resolve_default(&[])`; `set_cookie_paths` calls
  `load_remembered(paths.clone(), &|| resolve_default(&paths))`. I kept the name
  `resolve_default`, not the fix text's `resolve`, so the closure `resolve` does not share a
  name with the function. S4c's GREEN line names this wiring. Machine check: a scratch
  model of the borrow shape compiles and runs (`ok: field /r`). The fix text's "obvious
  closure" `|| resolve_default(ctl.node.remembered())` fails with `error[E0502]: cannot
  borrow ctl.node as mutable because it is also borrowed as immutable`.
- I-2 (folded): verified (S4b came before S5a, which adds `SelectableNotice` and the look
  properties). S4b: `ConnectedLine` is an `ActionNotice`-shaped `Icon` + `Text` with the
  look of D24-E32 (4), id `node-connected`. S4a (`node-network`) and S4c (`node-first-run`)
  are plain `Text`s with their (19) look. S5a's GREEN converts all three, and S5a's RED
  message quotes `node_form_selectable_blocks` failing on them. "Names" `ConnectedLine`
  says the same. The placement matches `ActionNotice` (`widgets.slint` L71-87: icon 14 px,
  x 0, y 2 px; text x 20 px).
- I-3 (folded): verified, `round_screens.rs` L1877-1990: each state's `start_up` leaves the
  route at `Node`. G4's rule and the S4a row now say: assert route `Node`, the name and not
  the text, no Retry; then `to_start` and the existing size loop. The helpers it names
  (`route`, `state_name`, `bar_texts`, `bar_retry`, `to_start`) exist (L318, L332, L1527,
  L1538, L343).
- I-4 (folded): verified, with one detail corrected. In std, `ERROR_NOT_READY` = 21,
  `ERROR_INVALID_DATA` = 13 and `ERROR_ACCESS_DENIED` = 5 (`windows_sys.rs` L1867, L1619,
  L671). Only 5 maps to `PermissionDenied` (`pal/windows/mod.rs` L71). 13 has no
  mapping, so its kind is not `InvalidData` as r1 says, but it is still not
  `PermissionDenied`, so the failure stands. CI's Windows job runs nextest `--all-targets`
  on `x86_64-pc-windows-gnu` (ci.yml L300). The fold adds a "Windows" test seam.
  `cookie_read_failure_kinds`: the errno cases are `#[cfg(unix)]`; under `#[cfg(windows)]`,
  `from_raw_os_error(5)` gives `Folder` for a folder and `PermissionDenied` otherwise,
  with text `err.to_string()`. `cookie_read_real_files` is `#[cfg(target_os = "linux")]`.
  `check_1_cookie_unreadable_u1a`'s folder text is compared with
  `read_to_string(&d).unwrap_err().to_string()`. The non-UTF-8 case of
  `remember_skips_unrememberable` is `#[cfg(unix)]`. Machine check: no row exists as code
  yet, so I compiled a scratch lib with `rustc --target x86_64-pc-windows-gnu` (Rust
  1.92, `nix develop .#`). The gated form compiles; the same file without
  `#[cfg(unix)]` fails (`error[E0433]: could not find unix in os`, `error[E0599]: no
  function ... from_bytes`, exit 1). Checker: `from_raw_os_error(5)` and `#[cfg(unix)]`
  are now required values of the row's model. Red proof `windows-case-missing`.
- I-5 (folded): verified (the first-run line needs nothing remembered at start). The new
  states are: Not connected with a `MemoryStore` [A, B], where A exists, so the field is A
  and B's row shows; and U1 at the start-up try with no store, then Port emptied, so the
  first-run line, the refusal and the state text show. A is an existing file so that the
  row does not depend on whether the test machine has a signet cookie at the system
  path. The Catches cell gains (first-run-text), and S5a's Build mutants gain "the
  first-run line a plain `Text`".
- I-6 (folded): verified against spec §4.2.1 ("When a Connect gives Synced … writes
  `cookie-paths.tmp` …, then renames it"). `AfterConnect.save_remembered` is true at every
  Synced, whether or not the list moved, and `set_cookie_paths` saves on it.
  `node_remembers_on_synced` adds a second /a Synced while /a is at the top: list
  unchanged, true. Its Catches cell gains (every-connect) and (save-on-change).
  `node_screen_reads_store_once` gets `saved().len()` 3, and S4c's Build mutants gain the
  save-on-change mutant. Checker: a new model `m_save`, where both mutants fail the
  row's values. Red proof `save-mutant-unnamed`.
- I-7 (folded): verified (today's `SelectableText` is a read-only `TextInput`; nothing in
  S5a's RED made those rows fail). Three facts checked in Slint source first. A
  `Flickable` that cannot scroll passes the wheel on (`items/flickable.rs` L469-477), so
  r1's "own `Flickable`" mutant would pass the wheel row. It is now "a `Flickable` whose
  `viewport-height` is twice its height", and the row's Catches cell says so.
  `harness.slint` already exists (`RoundPartsWindow`). `FocusScope` has
  `capture-key-pressed` (`input_items.rs` L567), so the Tab mutant uses it, not
  `key-pressed`. S5a's RED adds `SelectableHarness` to `harness.slint` with today's
  `SelectableText` (plus `out` `anchor`/`cursor`, a seam), `PanelLines` (exported) and a
  `SelectableNotice` stub. The nine rows are listed as guard rows, each now has a Build
  mutant, and the implementer protocol allows guard rows to pass at RED. Checker: a new
  part `screen mutants` (every RED row not marked rewritten, of a step with Build mutants,
  is named in that list; guard rows are rows of their step). It found that S4c's
  `config_dir_is_the_scan_records_folder` had no build mutant, so one was added
  (`config_dir` giving `~/.refugium`). Red proof `screen-mutant-missing`.
- M-1 to M-5, N-1 and the design concern: not folded. They are filed as FOLLOWUPS
  `walk2-pr1-plan-r1-deferred-minors` (deferred-minor).
- P-1 and P-3: FOLLOWUPS `walk2-fix-provisional` changed from owed-to-brian to `ratified
  2026-10-22` (Brian: "These are approved"). The entry's status line says so.

## New PROVISIONAL items

None. I-6 follows the spec's literal text, the I-4 cases use texts the spec already
defines (R-1, the error's own `Display`), and the other fixes are order and test text.

## Machine checks (run on 4009d6c's tree)

```
plan-walk2-pr1-check: 60 passed, 0 failed
PASS red proof save-mutant-unnamed: exit 1, FAIL mutants: node_remembers_on_synced: the row's Catches cell does not name mutant 'save-on-change'
PASS red proof windows-case-missing: exit 1, FAIL mutants: cookie_read_failure_kinds: value 'from_raw_os_error(5)' the model uses is not in the row
PASS red proof screen-mutant-missing: exit 1, FAIL screen mutants: S5a: row selectable_text_wheel_scrolls_page is named by no Build mutant
PASS filter S1..S5b parse; match 1, 0, 0, 3, 0, 0, 0, 2
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr1: 21 passed, 0 failed      (gate exit 0; six earlier red proofs still pass)
code-docs check: ok (197 code files, 309 docs files, 14 listed as code)
run-decision tests: 68 passed, 0 failed
cite check: mr citations: 53, misses: 0; rpc misses: 0 (exit 0)
wizard_texts: 9 tests run: 9 passed
```

Not covered (the gate's own NOT COVERED line): whether a row's Expected is what the spec
means; layout values; whether a screen row can fail (the build mutants at GREEN show
that); the Windows and xvfb jobs; FOLLOWUPS' OP lines. Windows coverage here is the
scratch `rustc --target x86_64-pc-windows-gnu` check above, not the CI job.
